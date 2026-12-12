Feature: Delete a fixture
  People allowed to write in a project delete its fixtures, unless another fixture links to
  them.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permission read
    And the project "Rocket" has the domain entity "Customer" with the properties "email: string"
    And the project "Rocket" has the domain entity "Order" with the associations "customer: one Customer as orders: many"
    And the domain entity "Customer" has the fixture "Ada" with the values "email = ada@example.com"
    And the domain entity "Customer" has the fixture "Grace" with the values "email = grace@example.com"
    And the domain entity "Order" has the fixture "First order" with the values "" and the links "customer = Ada"

  Scenario: Deleting a fixture
    Given I am signed in as Alice
    When I want to delete a fixture with:
      | fixture | Grace |
    And I want to list the project fixtures with:
      | project | Rocket |
    Then the answer lists:
      | name        |
      | Ada         |
      | First order |

  Scenario: A fixture that another fixture links to cannot be deleted
    Given I am signed in as Alice
    When I want to delete a fixture with:
      | fixture | Ada |
    Then it fails because the domain fixture is used by another fixture

  Scenario: Members who may only read cannot delete fixtures
    Given I am signed in as Bob
    When I want to delete a fixture with:
      | fixture | Grace |
    Then it fails because I am not allowed to write in the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to delete a fixture with:
      | fixture | Grace |
    Then it fails because the project is archived
