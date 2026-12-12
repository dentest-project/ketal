Feature: Remodel a domain entity
  People allowed to write in a project remodel the entities of its domain model. The members
  they keep keep their identity, and the fixtures of the entity must still conform to it.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permission read
    And the project "Rocket" has the domain entity "Customer" with the properties "email: string; nickname: string?"
    And the project "Rocket" has the domain entity "Product"
    And the domain entity "Customer" has the fixture "Ada" with the values "email = ada@example.com"

  Scenario: Remodelling an entity
    Given I am signed in as Alice
    When I want to remodel a domain entity with:
      | domain entity | Customer                                                |
      | name          | Client                                                  |
      | description   | Someone who buys                                        |
      | properties    | email: string (format email); nickname: string?; age: integer? |
      | associations  | favourite: eventually one Product as fans: many         |
    Then the answer contains:
      | name                   | Client                 |
      | description            | Someone who buys       |
      | properties             | email, nickname, age   |
      | associations           | favourite              |

  Scenario: The fixtures keep their values
    Given I am signed in as Alice
    When I want to remodel a domain entity with:
      | domain entity | Customer                                        |
      | name          | Client                                          |
      | properties    | nickname: string?; email: string (max length 50) |
      | associations  | nothing                                         |
    And I want to show a fixture with:
      | fixture | Ada |
    Then the answer contains:
      | entity                         | Client          |
      | property values' property      | email           |
      | property values' string value  | ada@example.com |

  Scenario: The fixtures must still conform to the entity
    Given I am signed in as Alice
    When I want to remodel a domain entity with:
      | domain entity | Customer                                                         |
      | name          | Customer                                                         |
      | properties    | email: string (max length 5); nickname: string?; age: integer |
      | associations  | nothing                                                          |
    Then it fails because the domain schema is incompatible
    And the failure details contain:
      | fixture | Ada |
    And the violations are:
      | property path     | message                                                 |
      | propertyValues[0] | The "email" property must contain at most 5 characters. |
      | propertyValues    | The "age" property requires a value.                    |

  Scenario: A property that a fixture uses cannot be removed
    Given I am signed in as Alice
    When I want to remodel a domain entity with:
      | domain entity | Customer          |
      | name          | Customer          |
      | properties    | nickname: string? |
      | associations  | nothing           |
    Then it fails because the domain schema is incompatible
    And the violations are:
      | property path              | message                                                          |
      | propertyValues[0].property | The "email" property is not defined on the instantiated entity. |

  Scenario: Entity names are unique within a project
    Given I am signed in as Alice
    When I want to remodel a domain entity with:
      | domain entity | Customer                          |
      | name          | Product                           |
      | properties    | email: string; nickname: string? |
      | associations  | nothing                           |
    Then it fails because the domain entity already exists

  Scenario: Remodelling an entity that does not exist
    Given I am signed in as Alice
    When I want to delete a domain entity with:
      | domain entity | Product |
    And I want to remodel a domain entity with:
      | domain entity | Product |
      | name          | Product |
      | properties    | nothing |
      | associations  | nothing |
    Then it fails because the domain entity does not exist

  Scenario: Members who may only read cannot change the domain model
    Given I am signed in as Bob
    When I want to remodel a domain entity with:
      | domain entity | Product |
      | name          | Item    |
      | properties    | nothing |
      | associations  | nothing |
    Then it fails because I am not allowed to write in the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to remodel a domain entity with:
      | domain entity | Product |
      | name          | Item    |
      | properties    | nothing |
      | associations  | nothing |
    Then it fails because the project is archived
