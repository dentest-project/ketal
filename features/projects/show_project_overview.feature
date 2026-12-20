Feature: Show the overview of a project
  People who may read a project see how far its specification goes: the entities of its domain
  with their properties and fixtures, its features with their scenarios and the fixtures they use,
  and how many steps its library holds.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the public project "Rocket"
    And Alice created the private project "Shuttle"
    And "root of Rocket" contains the folder "Specs"
    And the project "Rocket" has the domain entity "Customer" with the properties "email: string; age: integer?"
    And the project "Rocket" has the domain entity "Order" with the properties "total: decimal"
    And the domain entity "Customer" has the fixture "Ada" with the values "email = ada@example.com; age = 36"
    And the domain entity "Customer" has the fixture "Grace" with the values "email = grace@example.com"
    And the project "Rocket" has the given step "a customer is signed in"
    And the project "Rocket" has the when step "the customer orders"
    And "Specs" contains the feature "Order a flight"
    And "Specs" contains the feature "Cancel a flight"
    And "Order a flight" has the scenario "Before every order"
    And "Order a flight" has the scenario "Ordering"
    And the scenario "Before every order" of "Order a flight" is the background
    And the feature "Order a flight" uses the fixture "Ada"
    And the feature "Order a flight" is ready to dev

  Scenario: The entities come with their properties and fixtures
    Given I am signed in as Alice
    When I want to show the project overview with:
      | project | Rocket |
    Then the answer contains:
      | entities             | Customer, Order |
      | entities' properties | 2, 1            |
      | entities' fixtures   | 2, 0            |

  Scenario: The features come with their status, folder, scenarios and fixtures
    Given I am signed in as Alice
    When I want to show the project overview with:
      | project | Rocket |
    Then the answer contains:
      | features            | Cancel a flight, Order a flight |
      | features' status    | draft, ready to dev             |
      | features' folder    | Specs, Specs                    |
      | features' scenarios | 0, 1                            |
      | features' fixtures  | 0, 1                            |

  Scenario: The steps of the library are counted
    Given I am signed in as Alice
    When I want to show the project overview with:
      | project | Rocket |
    Then the answer contains:
      | steps | 2 |

  Scenario: A project without content has an empty overview
    Given I am signed in as Alice
    When I want to show the project overview with:
      | project | Shuttle |
    Then the answer contains:
      | entities | nothing |
      | features | nothing |
      | steps    | 0       |

  Scenario: Anyone may read the overview of a public project
    Given I am not signed in
    When I want to show the project overview with:
      | project | Rocket |
    Then it succeeds

  Scenario: People who may not read the project
    Given I am signed in as Bob
    When I want to show the project overview with:
      | project | Shuttle |
    Then it fails because I am not allowed to read the project
