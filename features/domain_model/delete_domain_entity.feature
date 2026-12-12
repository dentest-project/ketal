Feature: Delete a domain entity
  People allowed to write in a project delete entities of its domain model. The fixtures of
  the entity and the associations that target it go with it.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permission read
    And the project "Rocket" has the domain entity "Customer" with the properties "email: string"
    And the project "Rocket" has the domain entity "Order" with the properties "total: integer" and the associations "customer: one Customer as orders: many"
    And the domain entity "Customer" has the fixture "Ada" with the values "email = ada@example.com"
    And the domain entity "Order" has the fixture "First order" with the values "total = 3" and the links "customer = Ada"

  Scenario: Deleting an entity
    Given I am signed in as Alice
    When I want to delete a domain entity with:
      | domain entity | Customer |
    And I want to show the project domain model with:
      | project | Rocket |
    Then the answer lists:
      | name  | associations |
      | Order | nothing      |

  Scenario: The fixtures of the entity are deleted with it
    Given I am signed in as Alice
    When I want to delete a domain entity with:
      | domain entity | Customer |
    And I want to list the project fixtures with:
      | project | Rocket |
    Then the answer lists:
      | name        | association values |
      | First order | nothing            |

  Scenario: Members who may only read cannot change the domain model
    Given I am signed in as Bob
    When I want to delete a domain entity with:
      | domain entity | Customer |
    Then it fails because I am not allowed to write in the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to delete a domain entity with:
      | domain entity | Customer |
    Then it fails because the project is archived
